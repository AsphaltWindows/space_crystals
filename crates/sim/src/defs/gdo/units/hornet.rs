//! The Hornet — `factions/gdo/units/hornet.md`: the GDO's air-to-ground attack aircraft, produced at the Airfield, a
//! HoverCraft (a chopper) that fires air-to-ground missiles. Its numbers are the design's "Placeholder stats", its
//! DragMovement and its missile among them. It carries a limited ammo and reloads at its assigned Airfield
//! (`> AttackAttributes`, `crate::aircraft`), and the Airfield trains it ([`RECIPE`]). It rearms there
//! (`crate::landing`), and its missile bursts at the spot it flies to.

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AmmoDef, AttackAttrs, AttackType, BlastDomain, MovementAttrs, TargetDomain, TargetType, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::math::PI;
use crate::player::Faction;
use crate::units::SU_PER_GU;

/// `factions/gdo/units/hornet.md`: its placeholder stats.
pub(crate) const HORNET: ObjectDef = ObjectDef {
    kind: ObjectKind::Hornet,
    name: "Hornet",
    faction: Some(Faction::Gdo), // Faction - GlobalDefenseOrganization
    category: Category::Unit,    // Entity Type - Unit
    footprint: Footprint::Silhouette { w: 48.0, h: 48.0 }, // Silhouette 48x48 space units
    selectable: true,            // `core/entities.md > Object Type > Selectable - true`
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,     // Groupable true
    sight_range: 7.0,    // SightRange 7 grid units
    max_hp: Some(120.0), // MaxHP 120
    armor: Armor {
        point: 1.0, // PointArmor 1
        full: 1.0,  // FullArmor 1
    },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverCraft, // UnitBase - HoverCraft (can hover in place, turns in place)
        // HoverCraft movement (DragMovement, as the HoverCraft base; designer placeholder): high drag and high thrust,
        // like the
        // Supply Chopper.
        movement: MovementAttrs::Drag {
            forward_acceleration: 0.8,
            omni_directional_acceleration: 0.1,
            drag_ratio: 0.1,
            turn_rate: 8.0 * PI / 180.0,
        },
        turret: None, // "No turret (fires forward; it turns in place to aim)."
        attack: Some(AttackAttrs {
            // DoublyDisjointed: not homing, the missile flies to where the target was, so it can be dodged; it can
            // Attack Ground.
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Ground, // "TargetDomain: Ground"
            // TargetType AoE, as the Rocketman's: the missile bursts at the spot it flies to (`systems/combat.md >
            // AoEDamage`;
            // friendly fire applies), hitting ground (and underground) objects only, as an air-to-ground weapon. If
            // nothing is in
            // the circle, it bursts harmlessly: its TargetDomain's blast (`BlastDomain::Attack`), always the ground's.
            target_type: TargetType::AoE {
                radius: 32.0 / SU_PER_GU,
                blast: BlastDomain::Attack,
            },
            // Damage is a total over the AoERadius (designer placeholder); a short Aim keeps it smooth; no MinRange
            // given.
            damage: 45.0,
            range: 5.0,
            min_range: 0.0,
            projectile_speed: Some(14.0),
            aim_ticks: 2,
            firing_ticks: 2,
            cooldown_ticks: 4,
            reload_ticks: 22,
            surge: None,
        }),
        unit_control_cost: Some(2), // UnitControlCost 2
        // **Placeholder (Q0181)**: SeparationRadius 56 su, its Silhouette's side and 8 su, as the Sparrow's and the
        // Dragonfly's 48 on their 40 (`systems/units.md > Air Collision`).
        separation_radius: Some(56.0),
        // Ammo: it must reload at its assigned Airfield (`> AttackAttributes`).
        ammo: Some(AmmoDef {
            max: 5,
            rearm_ticks_per_ammo: 32,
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
    frames: 320,
    requires: &[],
    supplies: 2,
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
            (1.0, 1.0),
            7.0,
            2,
        );
        assert_eq!(unit.base_def().domain, Domain::Air);
        assert!((unit.movement.max_speed() - 9.0).abs() < 1e-4, "top speed 9 su/frame");
        assert!((unit.movement.turn_rate().unwrap().to_degrees() - 8.0).abs() < 1e-4);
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
            (45.0, 5.0, Some(14.0))
        );
        assert_eq!(super::super::cycle(&attack), ((2, 2, 4, 22), 30));
        assert_eq!(unit.separation_radius, Some(56.0));
        assert_eq!(
            unit.ammo,
            Some(AmmoDef {
                max: 5,
                rearm_ticks_per_ammo: 32
            })
        );
        let recipe = Recipe {
            kind: ObjectKind::Hornet,
            cost: 150,
            frames: 320,
            requires: &[],
            supplies: 2,
        };
        assert_eq!(RECIPE, recipe);
    }

    /// The area damage shares, roughly 30 to a 64x40 vehicle hit square-on and 7 to a 24x24 infantry unit, before
    /// armor,
    /// by the area code's exact overlap (`crate::combat::overlap`; `systems/combat.md > AoEDamage`) of a burst on the
    /// centre of each: 33.3 to the Hand of Heaven's 64 × 40, its sides cut off; 8.06 to a Peacekeeper's 24 × 24, wholly
    /// inside.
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
