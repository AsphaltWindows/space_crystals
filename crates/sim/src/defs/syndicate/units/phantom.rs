//! The Phantom — `factions/syndicate/units/phantom.md`: the Aerospace Assembly trains it, and it rises out of and
//! descends into a Tier 3 Tunnel's air doors.

use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MovementAttrs, TargetDomain, TargetType, TurretAttrs, UnitBase,
    UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::defs::{CastCost, OnSelfDef, OnSelfEffect, SpellDef, Tech};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/syndicate/units/phantom.md`: it flies by its DragMovement and fires from its turret as any HoverCraft
/// does. The Aerospace Assembly trains it behind an Optics Lab; it comes out of a Tier 3 Tunnel's air exit door and
/// goes in by its air entry door (`crate::network`), rising and descending there for [`UnitDef::air_door_ticks`].
pub(crate) const PHANTOM: ObjectDef = ObjectDef {
    kind: ObjectKind::Phantom,
    name: "Phantom",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 44.0, h: 44.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 8.0,
    max_hp: Some(70.0),
    armor: Armor { point: 1.0, full: 1.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::HardenedFuselages,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverCraft,
        // DragMovement, a designer placeholder.
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(199.68),
            omni_directional_acceleration: per_sec2(76.8),
            drag_ratio: per_sec(1.92),
            turn_rate: per_sec(160.0 * PI / 180.0),
        },
        rugged_terrain_defense_bonus: None,
        turret: Some(TurretAttrs {
            turn_angle: 75.0 * PI / 180.0,
            turn_rate: per_sec(128.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            // Its Range makes it the Ranged subtype (`systems/combat.md > FullyConnected > Melee` is adjacent contact).
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Universal,
            target_type: TargetType::SingleTarget,
            damage: 12.0,
            range: 5.0,
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.0625),
            cooldown_ticks: secs(0.1875),
            reload_ticks: secs(0.625),
            // `factions/syndicate/structures/optics_lab.md > Research > Laser Weapons`.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::LaserWeapons,
                per_level: 1.0,
            }),
            ..AttackAttrs::BASE
        }),
        // Refract (`factions/syndicate/units/phantom.md > Refract (ability)`; `crate::refract`), its numbers
        // placeholders (`factions/syndicate/units/phantom.md > Placeholder stats`).
        spells: &[SpellDef::OnSelf(OnSelfDef {
            effect: OnSelfEffect::Refract,
            cost: CastCost::Free,
            time: secs(5.0),
            cooldown: secs(30.0),
            gate: Some(Tech::Refract),
            // `factions/syndicate/units/phantom.md > Refract (ability)`.
            flying_only: true,
        })],
        tunnel_space_cost: Some(2),
        // `factions/syndicate/units/phantom.md`: a designer placeholder.
        separation_radius: Some(52.0),
        // A designer placeholder.
        air_door_ticks: secs(1.0),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::Domain;
    use crate::defs::syndicate::tests::timings;

    #[test]
    fn the_phantom_follows_the_design() {
        let def = ObjectKind::Phantom.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Phantom", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(44.0, 44.0)));
        let one = Armor { point: 1.0, full: 1.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(70.0), None, one, 8.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!((unit.base, unit.base_def().domain), (UnitBase::HoverCraft, Domain::Air));
        let MovementAttrs::Drag {
            forward_acceleration,
            omni_directional_acceleration,
            drag_ratio,
            turn_rate,
        } = unit.movement
        else {
            panic!("{:?} is not DragMovement", unit.movement);
        };
        assert_eq!(
            (forward_acceleration, omni_directional_acceleration, drag_ratio),
            (0.78, 0.3, 0.12)
        );
        assert!((turn_rate.to_degrees() - 10.0).abs() < 1e-4, "10° a frame");
        assert!((unit.movement.max_speed() - 9.0).abs() < 1e-4, "top speed 9 su/frame");
        let turret = unit.turret.expect("a turret");
        assert!((turret.turn_angle.to_degrees() - 75.0).abs() < 1e-4, "a 75° cone");
        assert!((turret.turn_rate.to_degrees() - 8.0).abs() < 1e-4, "8° a frame");
        let attack = unit.attack.expect("its laser");
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        );
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (TargetDomain::Universal, TargetType::SingleTarget, 12.0)
        );
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (5.0, 0.0, None)
        );
        assert_eq!(timings(&attack), ((2, 1, 3, 10), 16), "12 damage a second");
        assert_eq!(
            unit.separation_radius,
            Some(52.0),
            "factions/syndicate/units/phantom.md"
        );
        assert!(52.0 > def.silhouette().unwrap().max_element());
        assert_eq!(
            unit.air_door_ticks, 16,
            "`factions/syndicate/units/phantom.md > Placeholder stats`"
        );
        assert_eq!(
            (
                unit.tunnel_space_cost,
                unit.unit_control_cost,
                unit.beacon_capacity_cost
            ),
            (Some(2), None, None)
        );
    }
}
