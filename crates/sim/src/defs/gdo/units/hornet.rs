//! The Hornet (`factions/gdo/units/hornet.md`). It reloads at its assigned Airfield (`> AttackAttributes`,
//! `crate::aircraft`), which trains it ([`RECIPE`]), and rearms there (`crate::landing`). Its missile is an area
//! attack.

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AmmoDef, AttackAttrs, AttackType, BlastDomain, MovementAttrs, Rearm, TargetDomain, TargetType, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// `factions/gdo/units/hornet.md`: its placeholder stats.
pub(crate) const HORNET: ObjectDef = ObjectDef {
    kind: ObjectKind::Hornet,
    name: "Hornet",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 48.0, h: 48.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(120.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::airframes(1.0),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverCraft,
        // As the Supply Chopper's (designer placeholder).
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(204.8),
            omni_directional_acceleration: per_sec2(25.6),
            drag_ratio: per_sec(1.6),
            turn_rate: per_sec(128.0 * PI / 180.0),
        },
        turret: None,
        attack: Some(AttackAttrs {
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Ground,
            // As the Rocketman's (`systems/combat.md > AoEDamage`). With nothing in the circle it bursts harmlessly, in
            // its TargetDomain's blast (`BlastDomain::Attack`), always the ground's.
            target_type: TargetType::AoE {
                radius: 32.0 / SU_PER_GU,
                blast: BlastDomain::Attack,
            },
            // Damage is a total over the AoERadius (designer placeholder); a short Aim keeps it smooth; no MinRange
            // given.
            damage: 45.0,
            range: 5.0,
            projectile_speed: Some(per_sec(224.0)),
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            reload_ticks: secs(1.375),
            // `factions/gdo/structures/arsenal.md > Research`: Missile Weapons.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::MissileWeapons,
                per_level: 5e+00,
            }),
            ..AttackAttrs::BASE
        }),
        unit_control_cost: Some(2),
        // `factions/gdo/units/hornet.md`: a designer placeholder.
        separation_radius: Some(56.0),
        ammo: Some(AmmoDef {
            max: 5,
            rearm_ticks_per_ammo: secs(2.0),
            rearm: Rearm::Assigned,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/airfield.md > Produces (so far)` and `factions/gdo/units/hornet.md > Placeholder stats`:
/// the Hornet, with its Supplies. The Airfield's (`super::super::structures::airfield`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Hornet,
    cost: 150,
    frames: secs(20.0),
    requires: &[],
    supplies: 2,
    flux: 0,
    alloys: 0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::Domain;

    /// The placeholder stats: a HoverCraft in the air, 48×48, MaxHP 120, armour 1/1, SightRange 7, Unit Control 2;
    /// DragMovement to a top speed of 9 su a frame, turning 8° a frame; no turret; a dodgeable missile at ground only,
    /// bursting over 32 su for 45 in all, up to 5 grid units at 14 su a frame, one every
    /// 32 frames; a SeparationRadius of 56 su, more than its Silhouette. 5 missiles, 32 frames each to rearm.
    /// Its Airfield entry, 150 Space Crystals and 2 Supplies in 320 frames.
    #[test]
    fn the_hornet_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::Hornet,
            "Hornet",
            (48.0, 48.0),
            UnitBase::HoverCraft,
            120.0,
            1.0,
            7.0,
            2,
        );
        assert_eq!(unit.base_def().domain, Domain::Air);
        assert!((unit.movement.max_speed() - 4.5).abs() < 1e-4, "top speed 9 su/tick");
        assert!((unit.movement.turn_rate().unwrap().to_degrees() - 4.0).abs() < 1e-4);
        assert_eq!(unit.turret, None);
        let attack = unit.attack.expect("its missiles");
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (
                AttackType::DoublyDisjointed,
                TargetDomain::Ground,
                TargetType::AoE {
                    radius: 0.5,
                    blast: BlastDomain::Attack
                }
            )
        );
        assert_eq!(
            (attack.damage, attack.range, attack.projectile_speed),
            (45.0, 5.0, Some(7.0))
        );
        assert_eq!(super::super::cycle(&attack), ((4, 4, 8, 44), 60));
        assert_eq!(unit.separation_radius, Some(56.0));
        assert_eq!(
            unit.ammo,
            Some(AmmoDef {
                max: 5,
                rearm_ticks_per_ammo: 64,
                rearm: Rearm::Assigned
            })
        );
        let recipe = Recipe {
            kind: ObjectKind::Hornet,
            cost: 150,
            frames: 640,
            requires: &[],
            supplies: 2,
            flux: 0,
            alloys: 0,
        };
        assert_eq!(RECIPE, recipe);
    }

    /// The area damage shares by the area code's exact overlap (`crate::combat::overlap`; `systems/combat.md >
    /// AoEDamage`) of a burst on the centre of each: 33.3 to the Hand of Heaven's 64 × 40, its sides cut off; 8.06 to a
    /// Peacekeeper's 24 × 24, wholly inside.
    #[test]
    fn a_burst_deals_its_shares_before_armour() {
        let attack = ObjectKind::Hornet.def().unit.as_ref().unwrap().attack.unwrap();
        let TargetType::AoE { radius, .. } = attack.target_type else {
            panic!("an area attack");
        };
        let r = radius * SU_PER_GU;
        assert_eq!(r, 32.0, "an AoERadius of 32 su");
        let share = |kind: ObjectKind| {
            let half = kind.def().silhouette().expect("a unit") / 2.0;
            attack.damage * crate::combat::overlap(glam::Vec2::ZERO, r, -half, half) / (PI * r * r)
        };
        let near = |share: f32, expected: f32| (share - expected).abs() < 0.05;
        let vehicle = share(ObjectKind::HandOfHeaven);
        assert!(near(vehicle, 33.31), "about 30 to a 64x40 vehicle square-on: {vehicle}");
        let infantry = share(ObjectKind::Peacekeeper);
        assert!(near(infantry, 8.06), "about 7 to a 24x24 infantry unit: {infantry}");
    }
}
